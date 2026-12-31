//! `REQ-CLI-052` to `REQ-CLI-054`: `stitch mcp`, as an agent's program runs it: started, spoken to line by line, and ended by
//! closing its input.

// Test code may unwrap and index. It runs `stitch` on files in folders of its own.
#![allow(clippy::unwrap_used, clippy::indexing_slicing, clippy::disallowed_methods)]

use std::io::Write as _;
use std::path::Path;
use std::process::{Command, Stdio};

use serde_json::{Value, json};
use stitchcraft_testkit::temp::TempDir;

/// A folder with `in` to read, which has a drawing and a machine file, `out` to write, and a file beside both.
fn folders(name: &str) -> TempDir {
    let dir = TempDir::new(&format!("mcp-{name}"));
    let conformance = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../conformance");
    for folder in ["in", "out"] {
        std::fs::create_dir(dir.join(folder)).unwrap();
    }
    std::fs::copy(conformance.join("fixtures/svg/strokes.svg"), dir.join("in").join("strokes.svg")).unwrap();
    std::fs::copy(conformance.join("golden/testsheets/TS-01.pes"), dir.join("in").join("sheet.pes")).unwrap();
    std::fs::copy(conformance.join("golden/testsheets/TS-01.pes"), dir.join("private.pes")).unwrap();
    dir
}

/// The server's answers to `requests`, each a method and its parameters, by their order.
fn ask(dir: &TempDir, requests: &[(&str, Value)]) -> Vec<Value> {
    ask_with(dir, &[], requests)
}

/// [`ask`], with the server started with `more` arguments.
fn ask_with(dir: &TempDir, more: &[&str], requests: &[(&str, Value)]) -> Vec<Value> {
    let mut server = stitchcraft_testkit::reach::case(Command::new(env!("CARGO_BIN_EXE_stitch")))
        .args(["mcp", "--read-root", "in", "--write-root", "out"])
        .args(more)
        .current_dir(dir)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    let lines: String = (requests.iter().enumerate())
        .map(|(id, (method, params))| format!("{}\n", json!({ "jsonrpc": "2.0", "id": id, "method": method, "params": params })))
        .collect();
    server.stdin.take().unwrap().write_all(lines.as_bytes()).unwrap();
    let ended = server.wait_with_output().unwrap();
    assert_eq!((ended.status.code(), String::from_utf8_lossy(&ended.stderr).as_ref()), (Some(0), ""));
    let answers: Vec<Value> = String::from_utf8(ended.stdout).unwrap().lines().map(|line| serde_json::from_str(line).unwrap()).collect();
    assert_eq!(answers.iter().map(|answer| answer["id"].as_u64().unwrap()).collect::<Vec<_>>(), (0..requests.len() as u64).collect::<Vec<_>>());
    answers
}

/// The result of calling the tool `name`.
fn call(dir: &TempDir, name: &str, arguments: &Value) -> Value {
    ask(dir, &[("tools/call", json!({ "name": name, "arguments": arguments }))])[0]["result"].clone()
}

fn said(result: &Value) -> &str {
    result["content"][0]["text"].as_str().unwrap()
}

fn picture(result: &Value) -> Option<&str> {
    let image = result["content"].as_array().unwrap().iter().find(|content| content["type"] == "image")?;
    assert_eq!(image["mimeType"], "image/png");
    image["data"].as_str()
}

/// How base64 writes the first bytes of a PNG file.
const PNG: &str = "iVBORw0KGgo";

#[test]
fn req_cli_052_an_agent_plans_a_drawing_and_sees_it() {
    let dir = folders("plan");
    let planned = call(&dir, "plan", &json!({ "design": "in/strokes.svg", "output": "out/strokes.pes", "auto": false }));
    assert_eq!(planned["isError"], false, "{}", said(&planned));
    assert!(picture(&planned).unwrap().starts_with(PNG));
    let (report, written) = (&planned["structuredContent"], std::fs::read(dir.join("out").join("strokes.pes")).unwrap());
    assert_eq!(report["file"]["bytes"].as_u64().unwrap(), written.len() as u64);
    assert!(report["stitches"].as_u64().unwrap() > 0 && said(&planned).contains(" stitches, "));
    // The same command from a terminal writes the same bytes.
    let typed = stitchcraft_testkit::reach::case(Command::new(env!("CARGO_BIN_EXE_stitch")))
        .args(["plan", "in/strokes.svg", "-o", "out/typed.pes"])
        .current_dir(&dir)
        .output()
        .unwrap();
    assert!(typed.status.success());
    assert_eq!(std::fs::read(dir.join("out").join("typed.pes")).unwrap().len(), written.len());
    assert!(!said(&planned).contains("report"), "{}", said(&planned));
    // Nothing is left beside what was asked for.
    assert_eq!(std::fs::read_dir(dir.join("out")).unwrap().count(), 2);

    let inspected = call(&dir, "inspect", &json!({ "file": "in/sheet.pes" }));
    assert!(
        picture(&inspected).unwrap().starts_with(PNG) && inspected["structuredContent"]["thickness"].is_object(),
        "{}",
        inspected["structuredContent"]
    );
    let drawn = call(&dir, "preview", &json!({ "file": "in/sheet.pes", "output": "out/sheet.png", "scale": 2, "style": "simple" }));
    let png = std::fs::read(dir.join("out").join("sheet.png")).unwrap();
    assert_eq!(picture(&drawn).unwrap().len(), png.len().div_ceil(3) * 4, "the picture asked for, and no other");
    // The page a person watches the design sew in comes with the picture of the file it plays.
    let played = call(&dir, "preview", &json!({ "file": "in/sheet.pes", "output": "out/sheet.html" }));
    assert!(picture(&played).unwrap().starts_with(PNG) && played["structuredContent"]["page"]["stitches"].as_u64() > Some(0), "{played}");
    assert!(std::fs::read_to_string(dir.join("out").join("sheet.html")).unwrap().starts_with("<!DOCTYPE html>"));
    let described = call(&dir, "describe", &json!({ "parts": ["profiles", "exit-statuses"] }));
    let described: Value = serde_json::from_str(said(&described)).unwrap();
    assert_eq!(described["profiles"][0]["id"], "brother-pe800-5x7");
    assert!(described["exit_statuses"].is_array() && described["commands"].is_null());
    // A tool that needs no arguments is called without any.
    let profiles = ask(&dir, &[("tools/call", json!({ "name": "profiles" }))])[0]["result"].clone();
    assert!(profiles["isError"] == false && said(&profiles).contains("brother-pe800-5x7"), "{profiles}");
}

#[test]
fn req_cli_052_the_server_says_who_it_is_in_the_version_a_client_speaks() {
    let dir = folders("hello");
    let hello =
        |version: &str| ("initialize", json!({ "protocolVersion": version, "capabilities": {}, "clientInfo": { "name": "a", "version": "1" } }));
    let answers = ask(&dir, &[hello("2025-06-18"), hello("1999-01-01"), ("ping", json!({})), ("tools/call", json!({ "name": "sew" }))]);
    assert_eq!(answers[0]["result"]["protocolVersion"], "2025-06-18");
    assert_eq!(answers[1]["result"]["protocolVersion"], "2025-11-25", "the newest it speaks");
    assert_eq!(
        (&answers[0]["result"]["serverInfo"]["name"], &answers[0]["result"]["capabilities"]),
        (&json!("stitchcraft"), &json!({ "tools": {} }))
    );
    assert_eq!((&answers[2]["result"], &answers[3]["error"]["code"]), (&json!({}), &json!(-32602)));
    let told = answers[0]["result"]["instructions"].as_str().unwrap();
    assert!(told.contains("ask which embroidery machine the person has") && told.contains("Brother PE800 with its 5 × 7 in hoop."), "{told}");
    assert!(told.contains("as in brother-pe800-5x7@120x200"), "and a hoop that isn't listed: {told}");
}

#[test]
fn req_cli_053_each_command_is_a_tool_with_its_own_arguments() {
    let dir = folders("tools");
    let listed = ask(&dir, &[("tools/list", json!({}))])[0]["result"]["tools"].clone();
    let names: Vec<&str> = listed.as_array().unwrap().iter().map(|tool| tool["name"].as_str().unwrap()).collect();
    assert_eq!(
        names,
        [
            "folders",
            "plan",
            "objects",
            "expand",
            "lettering",
            "font_sample",
            "testsheet",
            "inspect",
            "compare",
            "preview",
            "convert",
            "join",
            "names",
            "profiles",
            "palette",
            "cutout",
            "describe",
            "explain"
        ]
    );
    for tool in listed.as_array().unwrap() {
        let properties = tool["inputSchema"]["properties"].as_object().unwrap();
        assert!(!properties.contains_key("report") && !properties.contains_key("vectorcraft_cli"), "{}", tool["name"]);
        assert!(!tool["description"].as_str().unwrap().is_empty());
    }
    let plan = &listed[1];
    assert_eq!(plan["inputSchema"]["required"], json!(["design", "output"]));
    let of = |name: &str| &plan["inputSchema"]["properties"][name];
    assert_eq!((&of("auto")["type"], &of("format")["enum"]), (&json!("boolean"), &json!(["pes", "dst", "jef", "exp", "vp3"])));
    assert_eq!((&of("set")["type"], &of("design")["type"], &of("size")["type"]), (&json!("array"), &json!("string"), &json!(["string", "number"])));
    assert!(of("design")["description"].is_string() && listed[9]["inputSchema"]["properties"]["scale"]["default"].is_string());
    let read_only: Vec<&str> = (listed.as_array().unwrap().iter())
        .filter(|tool| tool["annotations"]["readOnlyHint"] == true)
        .map(|tool| tool["name"].as_str().unwrap())
        .collect();
    assert_eq!(read_only, ["folders", "inspect", "profiles", "describe", "explain"]);
}

#[test]
fn req_cli_069_an_agent_joins_a_design_it_may_only_read_with_one_it_made() {
    let dir = folders("join");
    let name = ("tools/call", json!({ "name": "convert", "arguments": { "file": "in/sheet.pes", "output": "out/name.pes" } }));
    let both = json!({ "first": "in/sheet.pes", "added": "out/name.pes", "output": "out/both.pes", "at": "-2,30", "preview": "out/both.png" });
    let join = ("tools/call", json!({ "name": "join", "arguments": both }));
    let joined = ask(&dir, &[name, join])[1]["result"].clone();
    assert_eq!(joined["isError"], false, "{joined}");
    let report = |file: &str| call(&dir, "inspect", &json!({ "file": file }))["structuredContent"].clone();
    let (one, both) = (report("in/sheet.pes"), &joined["structuredContent"]);
    assert_eq!(both["stitches"].as_u64(), one["stitches"].as_u64().map(|stitches| 2 * stitches));
    assert!(picture(&joined).is_some_and(|image| image.starts_with(PNG)), "the agent sees what comes out");
}

/// A font of one letter, an `a` that is a line, as a folder of Ink/Stitch's font format.
pub const LETTER: &str = r##"<svg xmlns="http://www.w3.org/2000/svg" xmlns:inkscape="http://www.inkscape.org/namespaces/inkscape" xmlns:sodipodi="http://sodipodi.sourceforge.net/DTD/sodipodi-0.dtd" width="100mm" height="100mm" viewBox="0 0 100 100"><sodipodi:namedview id="base"><sodipodi:guide position="0,30" orientation="0,1" inkscape:label="baseline"/></sodipodi:namedview><g inkscape:groupmode="layer" inkscape:label="GlyphLayer-a"><path id="pa" d="M 0,60 L 4,70" style="fill:none;stroke:#000000;stroke-width:0.4"/></g></svg>"##;

#[test]
fn req_cli_079_an_agent_makes_a_file_for_each_name_sees_them_all_and_reads_each_back() {
    let dir = folders("names");
    std::fs::create_dir(dir.join("in/font")).unwrap();
    std::fs::write(dir.join("in/font/font.json"), r#"{"name": "Test", "size": 10, "min_scale": 0.5, "max_scale": 4}"#).unwrap();
    std::fs::write(dir.join("in/font/ltr.svg"), LETTER).unwrap();
    std::fs::write(dir.join("in/team.txt"), "aa\naaa\n").unwrap();
    let asked = json!({ "names": ["a"], "list": "in/team.txt", "font": "in/font", "folder": "out/team", "preview": "out/team.png" });
    let one = ("tools/call", json!({ "name": "inspect", "arguments": { "file": "out/team/aaa.pes" } }));
    let answers = ask(&dir, &[("tools/call", json!({ "name": "names", "arguments": asked })), one]);
    let [made, read] = [0, 1].map(|place| answers[place]["result"].clone());
    assert_eq!((&made["isError"], &read["isError"]), (&json!(false), &json!(false)), "{made} {read}");
    assert_eq!(made["structuredContent"]["names"].as_array().unwrap().len(), 3);
    assert!(picture(&made).is_some_and(|image| image.starts_with(PNG)), "the agent sees them all");
    // A list is read where files are read, and the folder lies where they are written.
    std::fs::write(dir.join("private.txt"), "a").unwrap();
    for (key, path) in [("list", "private.txt"), ("folder", "in/team")] {
        let mut asked = json!({ "names": ["a"], "font": "in/font", "folder": "out/team" });
        asked[key] = json!(path);
        let refused = call(&dir, "names", &asked);
        assert!(refused["isError"] == true && said(&refused).contains(&format!("`{key}`: this server may")), "{refused}");
    }
}

#[test]
fn req_cli_081_an_agent_makes_a_design_in_several_sizes_and_sees_them_all() {
    let dir = folders("sizes");
    let asked = json!({ "design": "in/strokes.svg", "auto": true, "output": "out/s.pes", "sizes": ["30", "50"], "preview": "out/all.png" });
    let one = ("tools/call", json!({ "name": "inspect", "arguments": { "file": "out/s 50 mm.pes" } }));
    let answers = ask(&dir, &[("tools/call", json!({ "name": "plan", "arguments": asked })), one]);
    let [made, read] = [0, 1].map(|place| answers[place]["result"].clone());
    assert_eq!((&made["isError"], &read["isError"]), (&json!(false), &json!(false)), "{made} {read}");
    assert_eq!(made["structuredContent"]["sizes"].as_array().unwrap().len(), 2);
    assert!(picture(&made).is_some_and(|image| image.starts_with(PNG)), "the agent sees them all");
}

#[test]
fn req_cli_053_a_call_that_is_wrong_says_why_and_runs_nothing() {
    let dir = folders("wrong");
    let refused = |name: &str, arguments: Value, why: &str| {
        let result = call(&dir, name, &arguments);
        assert!(result["isError"] == true && said(&result).contains(why), "{result}");
    };
    refused("plan", json!({ "design": "in/strokes.svg" }), "--output");
    refused("plan", json!({ "design": "in/strokes.svg", "output": "out/a.pes", "color": 3 }), "no argument `color`");
    refused("plan", json!({ "design": "in/strokes.svg", "output": "out/a.pes", "auto": "yes" }), "`auto` is to be true or false");
    refused("plan", json!({ "design": {}, "output": "out/a.pes" }), "`design` is to be text or a number");
    refused("plan", json!({ "design": ["in/strokes.svg"], "output": "out/a.pes" }), "`design` is to be text or a number");
    refused("plan", json!({ "design": true, "output": "out/a.pes" }), "`design` is to be text or a number");
    refused("plan", json!(["in/strokes.svg"]), "a JSON object");
    refused("explain", json!({ "code": "SC-X1" }), "is not a StitchCraft diagnostic code");
    // A value that starts with a dash is a value, and no option.
    refused("explain", json!({ "code": "--help" }), "`--help` is not a StitchCraft diagnostic code");
    assert_eq!(std::fs::read_dir(dir.join("out")).unwrap().count(), 0);
    // An error in the design is a result with its report, and a list and a switch are given as JSON gives them.
    let failed = call(&dir, "convert", &json!({ "file": "in/strokes.svg", "output": "out/a.dst" }));
    assert_eq!(
        (&failed["isError"], &failed["structuredContent"]["diagnostics"][0]["code"], picture(&failed)),
        (&json!(true), &json!("SC-E0603"), None)
    );
    let set = call(
        &dir,
        "plan",
        &json!({ "design": "in/strokes.svg", "output": "out/a.pes", "auto": true, "set": ["auto_base_layer=false", "auto_no_such=1"] }),
    );
    assert!(said(&set).contains("auto_no_such"), "{}", said(&set));
}

#[test]
fn req_cli_054_an_agent_reads_and_writes_only_in_the_folders_named() {
    let dir = folders("reach");
    let private = std::fs::read(dir.join("private.pes")).unwrap();
    let refused = |name: &str, arguments: Value, does: &str| {
        let result = call(&dir, name, &arguments);
        assert!(result["isError"] == true && said(&result).contains(&format!("may {does} no file")), "{result}");
    };
    refused("inspect", json!({ "file": "private.pes" }), "read");
    refused("inspect", json!({ "file": "in/../private.pes" }), "read");
    refused("inspect", json!({ "file": dir.join("private.pes") }), "read");
    refused("lettering", json!({ "text": "Hi", "font": "private.pes", "height": 9, "output": "out/a.pes" }), "read");
    refused("convert", json!({ "file": "in/sheet.pes", "output": "private.pes" }), "write");
    refused("convert", json!({ "file": "in/sheet.pes", "output": "in/new.pes" }), "write");
    refused("plan", json!({ "design": "in/strokes.svg", "output": "out/a.pes", "preview": "a.png" }), "write");
    refused("plan", json!({ "design": "in/strokes.svg", "output": "out/none/a.pes" }), "write");
    // The folder to write in isn't one to read in.
    std::fs::write(dir.join("out").join("own.pes"), &private).unwrap();
    refused("inspect", json!({ "file": "out/own.pes" }), "read");
    // What the server wrote itself it reads back, also under another name for its folder, and the next server doesn't.
    let make = |file: &str| ("tools/call", json!({ "name": "convert", "arguments": { "file": file, "output": "out/made.pes" } }));
    let look = |file: &str| ("tools/call", json!({ "name": "inspect", "arguments": { "file": file } }));
    let answers = ask(&dir, &[look("out/made.pes"), make("in/sheet.pes"), look("in/../out/made.pes"), look("out/own.pes")]);
    let wrong: Vec<bool> = answers.iter().map(|answer| answer["result"]["isError"] == true).collect();
    assert_eq!(wrong, [true, false, false, true], "{answers:?}");
    refused("inspect", json!({ "file": "out/made.pes" }), "read");
    std::fs::remove_file(dir.join("out").join("made.pes")).unwrap();
    // Nor is a program an agent's to name.
    let program = call(&dir, "plan", &json!({ "design": "in/strokes.svg", "output": "out/a.pes", "vectorcraft_cli": "/bin/sh" }));
    assert!(program["isError"] == true && said(&program).contains("no argument `vectorcraft_cli`"));
    assert_eq!(std::fs::read(dir.join("private.pes")).unwrap(), private);
    assert_eq!((std::fs::read_dir(dir.join("in")).unwrap().count(), std::fs::read_dir(dir.join("out")).unwrap().count()), (2, 1));
}

#[test]
fn req_cli_055_an_agent_learns_which_files_there_are() {
    let dir = folders("list");
    let listed = call(&dir, "folders", &json!({}));
    let folder = |name: &str| std::fs::canonicalize(dir.join(name)).unwrap();
    let expected = json!({
        "read": [folder("in")],
        "write": [folder("out")],
        "files": [folder("in").join("sheet.pes"), folder("in").join("strokes.svg")],
        "every_file_listed": true,
    });
    assert_eq!((&listed["structuredContent"], &listed["isError"]), (&expected, &json!(false)));
    assert_eq!(serde_json::from_str::<Value>(said(&listed)).unwrap(), expected);
}

#[cfg(unix)]
#[test]
fn req_cli_054_a_link_is_taken_where_it_leads() {
    let dir = folders("links");
    std::os::unix::fs::symlink(dir.join("private.pes"), dir.join("in").join("link.pes")).unwrap();
    std::os::unix::fs::symlink(dir.path(), dir.join("out").join("up")).unwrap();
    for (name, arguments) in [
        ("inspect", json!({ "file": "in/link.pes" })),
        ("convert", json!({ "file": "in/sheet.pes", "output": "out/up/private.pes" })),
        ("convert", json!({ "file": "in/sheet.pes", "output": "out/up/new.pes" })),
    ] {
        let result = call(&dir, name, &arguments);
        assert!(result["isError"] == true && said(&result).contains("this server may "), "{result}");
    }
}

#[test]
fn req_cli_054_the_server_starts_only_with_folders_it_can_use() {
    let dir = folders("start");
    let status = |args: &[&str]| {
        let server =
            stitchcraft_testkit::reach::case(Command::new(env!("CARGO_BIN_EXE_stitch"))).args(args).current_dir(&dir).stdin(Stdio::null()).output();
        server.unwrap().status.code()
    };
    assert_eq!(status(&["mcp"]), Some(2));
    assert_eq!(status(&["mcp", "--read-root", "in"]), Some(2));
    assert_eq!(status(&["mcp", "--write-root", "out"]), Some(2));
    assert_eq!(status(&["mcp", "--read-root", "in", "--write-root", "none"]), Some(3));
    assert_eq!(status(&["mcp", "--read-root", "private.pes", "--write-root", "out"]), Some(2));
    assert_eq!(status(&["mcp", "--read-root", "in", "--read-root", "out", "--write-root", "out"]), Some(0));
}

/// VectorCraft's server, played by a shell script: it writes what it is sent to `heard`, and answers by the method. Its
/// open design is a red square, the fixture `square` of these cases, which a copy gives in VectorCraft's own format only.
#[cfg(unix)]
mod vectorcraft {
    use std::os::unix::fs::PermissionsExt as _;
    use std::path::PathBuf;

    use super::*;

    /// A document of one red square 100 points wide, in base64.
    fn square() -> String {
        let path = r#"{"subpaths":[{"closed":true,"anchors":[{"p":[0,0]},{"p":[100,0]},{"p":[100,100]},{"p":[0,100]}]}]}"#;
        let paint = r#"{"kind":"fill","paint":{"type":"solid","color":{"model":"rgb","r":1,"g":0,"b":0}}}"#;
        let object = format!(r#"{{"id":2,"appearance":{{"items":[{paint}]}},"kind":{{"type":"path","path":{path}}}}}"#);
        let layer = format!(r#"{{"id":1,"kind":{{"type":"layer","children":[{object}]}}}}"#);
        let document = format!(r#"{{"format":"vectorcraft","version":4,"document":{{"layers":[{layer}]}}}}"#);
        stitchcraft_vectorcraft::base64(document.as_bytes())
    }

    /// The program, in `dir`. `window` is whether a window answers, and `copy` the text the copy's answer has.
    fn program(dir: &TempDir, window: bool, copy: &str) -> PathBuf {
        program_with(dir, window, copy, &json!([]))
    }

    /// [`program`], whose square has the live effects `effects`.
    fn program_with(dir: &TempDir, window: bool, copy: &str, effects: &Value) -> PathBuf {
        let tools = |names: &[&str]| names.iter().map(|name| json!({ "name": name, "inputSchema": {} })).collect::<Vec<_>>();
        let text = |text: &str, error: bool| json!({ "content": [{ "type": "text", "text": text }], "isError": error });
        // The first page of its tools has one named as a tool of `stitch` is.
        let pages = [
            json!({ "tools": tools(&["draw_shape", "plan"]), "nextCursor": "2" }),
            json!({ "tools": tools(&["run_command", "ui_inspect"]), "nextCursor": "3" }),
        ];
        // After the last page it goes on naming a next one, each empty, which is to be asked for once.
        let endless = json!({ "tools": [], "nextCursor": "3" });
        let answers = [
            ("*'\"initialize\"'*", json!({ "protocolVersion": "2025-11-25", "capabilities": {}, "serverInfo": {} })),
            ("*'\"cursor\":\"3\"'*", endless),
            ("*'\"cursor\"'*", pages[1].clone()),
            ("*tools/list*", pages[0].clone()),
            ("*ui_inspect*", text("the window", !window)),
            ("*document.serialize*vectorcraft*", text(copy, copy.starts_with("no "))),
            ("*effect.list*", text(&json!({ "applied": [{ "id": 2, "effects": effects, "items": [] }] }).to_string(), false)),
            ("*effect.*not_taken*", text("not_taken is no number", true)),
            ("*effect.*", text(&json!({ "ids": [2] }).to_string(), false)),
        ];
        let mut script = String::from("#!/bin/sh\necho \"$@\" > heard\nwhile IFS= read -r line; do\n  printf '%s\\n' \"$line\" >> heard\n");
        script.push_str("  id=$(printf '%s' \"$line\" | sed 's/.*\"id\":\\([0-9]*\\).*/\\1/')\n  case \"$line\" in\n");
        script.push_str("    *notifications*) ;;\n    *leave*) exit 0 ;;\n    *parting*) printf '{\"jsonrpc\":\"2.0\",\"id\":%s,\"result\":{\"content\":[],\"parting\":true}}' \"$id\"; exit 0 ;;\n    *wrong*) printf '{\"jsonrpc\":\"2.0\",\"id\":%s,\"error\":{\"code\":-32602,\"message\":\"no such shape\"}}\\n' \"$id\" ;;\n");
        for (at, (pattern, answer)) in answers.iter().enumerate() {
            std::fs::write(dir.join(format!("answer-{at}")), answer.to_string()).unwrap();
            // Before each answer it says something of its own and asks something, neither of which answers the call.
            script.push_str(&format!(
                "    {pattern}) echo '{{\"jsonrpc\":\"2.0\",\"method\":\"notifications/message\"}}'; echo '{{\"jsonrpc\":\"2.0\",\"id\":\"q\",\"method\":\"roots/list\"}}'; \
                 printf '{{\"jsonrpc\":\"2.0\",\"id\":%s,\"result\":%s}}\\n' \"$id\" \"$(cat answer-{at})\" ;;\n"
            ));
        }
        script.push_str("    *) printf '{\"jsonrpc\":\"2.0\",\"id\":%s,\"result\":{\"content\":[],\"isError\":false,\"drawn\":true}}\\n' \"$id\" ;;\n  esac\ndone\nsleep 0.3\necho done > left\n");
        let program = dir.join("vectorcraft-cli");
        std::fs::write(&program, script).unwrap();
        std::fs::set_permissions(&program, std::fs::Permissions::from_mode(0o755)).unwrap();
        program
    }

    fn copied() -> String {
        json!({ "dataBase64": square(), "warnings": [] }).to_string()
    }

    /// The server's answers with VectorCraft's program at `program`, running `mode`.
    fn beside(dir: &TempDir, program: &Path, mode: &str, requests: &[(&str, Value)]) -> Vec<Value> {
        ask_with(dir, &["--vectorcraft", mode, "--vectorcraft-cli", program.to_str().unwrap()], requests)
    }

    #[test]
    fn req_cli_062_an_agent_has_vectorcrafts_tools_beside_its_own() {
        let dir = folders("beside");
        let program = program(&dir, false, &copied());
        let drawn = json!({ "name": "draw_shape", "arguments": { "kind": "star" } });
        let wrong = json!({ "name": "draw_shape", "arguments": { "kind": "wrong" } });
        let requests = [
            ("initialize", json!({})),
            ("tools/list", json!({})),
            ("tools/call", drawn),
            ("tools/call", wrong),
            ("tools/call", json!({ "name": "none" })),
        ];
        let answers = beside(&dir, &program, "headless", &requests);
        assert!(answers[0]["result"]["instructions"].as_str().unwrap().contains("see_open_design"));
        let named = |answer: &Value| {
            answer["result"]["tools"].as_array().unwrap().iter().map(|tool| tool["name"].as_str().unwrap().to_string()).collect::<Vec<_>>()
        };
        let (with, without) = (named(&answers[1]), named(&ask(&dir, &[("tools/list", json!({}))])[0]));
        // Stitch's own first, `plan` among them once, then the 3 that VectorCraft alone has.
        assert_eq!(with[..without.len()], without[..]);
        assert_eq!(with[without.len()..], ["see_open_design", "see_open_objects", "set_open_stitches", "draw_shape", "run_command", "ui_inspect"]);
        // A call goes on as it came, and its answer comes back as it is, an error of the protocol too.
        assert_eq!(answers[2]["result"], json!({ "content": [], "isError": false, "drawn": true }));
        assert_eq!(answers[3]["error"], json!({ "code": -32602, "message": "no such shape" }));
        assert_eq!(answers[4]["error"]["code"], -32602);
        let heard = std::fs::read_to_string(dir.join("heard")).unwrap();
        assert!(heard.contains(r#""arguments":{"kind":"star"}"#), "{heard}");
        // It was told that there is no more to do, and was waited for.
        assert!(dir.join("left").exists());
        // Each question has a number of its own, by which its answer is known.
        let asked: Vec<Value> = heard.lines().filter_map(|line| serde_json::from_str(line).ok()).collect();
        let numbers: Vec<u64> = asked.iter().filter(|asked| asked.get("method").is_some()).filter_map(|asked| asked["id"].as_u64()).collect();
        assert!(numbers.len() > 4 && numbers.windows(2).all(|pair| pair[0] < pair[1]), "{numbers:?}");
        // Without a window it is held to the server's own folders.
        let folder = |name: &str| std::fs::canonicalize(dir.join(name)).unwrap().display().to_string();
        let started = format!("mcp --headless --automation-read-root {} --automation-write-root {}", folder("in"), folder("out"));
        assert_eq!(heard.lines().next(), Some(started.as_str()));
    }

    #[test]
    fn req_cli_063_the_open_design_is_seen_and_nothing_is_written() {
        let dir = folders("open");
        let program = program(&dir, true, &copied());
        let see = |arguments: Value| ("tools/call", json!({ "name": "see_open_design", "arguments": arguments }));
        let answers =
            beside(&dir, &program, "window", &[("tools/list", json!({})), see(json!({ "auto": true })), see(json!({ "output": "out/a.pes" }))]);
        let seen = &answers[1]["result"];
        assert_eq!(seen["isError"], false, "{}", said(seen));
        assert!(picture(seen).unwrap().starts_with(PNG) && seen["structuredContent"]["stitches"].as_u64().unwrap() > 100);
        // The files it was planned in are gone, and aren't named by where they were.
        assert_eq!(seen["structuredContent"]["design"], "open.vectorcraft");
        assert!(said(seen).starts_with("open.vectorcraft\n") && !seen.to_string().contains("stitch-open"), "{seen}");
        assert_eq!(std::fs::read_dir(dir.join("out")).unwrap().count(), 0);
        // It takes what `plan` takes but its files.
        let refused = &answers[2]["result"];
        assert!(refused["isError"] == true && said(refused).contains("no argument `output`"), "{refused}");
        let tools = answers[0]["result"]["tools"].as_array().unwrap();
        let schema = |name: &str| &tools.iter().find(|tool| tool["name"] == name).unwrap()["inputSchema"];
        let (own, plan) = (schema("see_open_design")["properties"].as_object().unwrap(), schema("plan")["properties"].as_object().unwrap());
        assert!(own.contains_key("profile") && !own.contains_key("output") && !own.contains_key("preview") && own.len() < plan.len());
        // An open window has folders of its own.
        assert_eq!(std::fs::read_to_string(dir.join("heard")).unwrap().lines().next(), Some("mcp"));
    }

    #[test]
    fn req_cli_063_the_open_design_is_shown_object_by_object() {
        let dir = folders("open-objects");
        let program = program(&dir, true, &copied());
        let see = |arguments: Value| ("tools/call", json!({ "name": "see_open_objects", "arguments": arguments }));
        let answers = beside(&dir, &program, "window", &[see(json!({ "auto": true })), see(json!({ "object": ["Moon"] }))]);
        let seen = &answers[0]["result"];
        assert_eq!(seen["isError"], false, "{}", said(seen));
        let objects = seen["structuredContent"]["objects"].as_array().unwrap();
        // The element ends in the object's id in VectorCraft, by which its tools take it.
        assert!(
            objects.iter().any(|object| object["element"].as_str().unwrap().starts_with("vc:") && object["stitches"].as_u64() > Some(100)),
            "{seen}"
        );
        assert!(picture(seen).unwrap().starts_with(PNG) && !seen.to_string().contains("stitch-open"));
        assert_eq!(std::fs::read_dir(dir.join("out")).unwrap().count(), 0);
        let unknown = &answers[1]["result"];
        assert!(unknown["isError"] == true && said(unknown).contains("no object `Moon`"), "{unknown}");
    }

    #[test]
    fn req_cli_063_a_design_vectorcraft_gives_no_copy_of_is_said() {
        for (copy, why) in
            [("no document is open", "no document is open"), ("{}", "no copy of the design"), (r#"{"dataBase64":"!"}"#, "no copy of the design")]
        {
            let dir = folders("no-copy");
            let program = program(&dir, true, copy);
            let answers = beside(&dir, &program, "headless", &[("tools/call", json!({ "name": "see_open_design" }))]);
            assert!(answers[0]["result"]["isError"] == true && said(&answers[0]["result"]).contains(why), "{:?}", answers[0]);
        }
    }

    #[test]
    fn req_cli_067_an_object_gets_its_stitches_in_one_command_and_the_answer_compares() {
        let ours = |name: &str| json!({ "id": format!("plugin.dev.stitchcraft.{name}"), "params": {} });
        let set = |arguments: Value| ("tools/call", json!({ "name": "set_open_stitches", "arguments": arguments }));
        let asked = json!({ "objects": ["vc:2"], "effect": "fill", "settings": { "angle": 45 } });
        // An object without an effect gets it. One that has it, after another program's, has its settings changed.
        let cases = [
            (json!([]), "effect.apply", json!({ "effect": "plugin.dev.stitchcraft.fill", "ids": [2], "item": null, "params": { "angle": 45 } })),
            (
                json!([{ "id": "stylize.dropShadow" }, ours("fill")]),
                "effect.setParams",
                json!({ "index": 1, "ids": [2], "item": null, "params": { "angle": 45 } }),
            ),
        ];
        for (effects, command, params) in cases {
            let dir = folders("set");
            let program = program_with(&dir, true, &copied(), &effects);
            let answer = beside(&dir, &program, "window", &[set(asked.clone())])[0]["result"].clone();
            assert_eq!(answer["isError"], false, "{}", said(&answer));
            // The design is what it was here, for the stand-in changes nothing.
            assert!(answer["structuredContent"]["verdict"] == "same" && picture(&answer).unwrap().starts_with(PNG), "{answer}");
            assert!(said(&answer).starts_with("before.vectorcraft → after.vectorcraft\n") && !answer.to_string().contains("stitch-open"));
            let heard = std::fs::read_to_string(dir.join("heard")).unwrap();
            let commands: Vec<Value> = heard
                .lines()
                .filter_map(|line| serde_json::from_str::<Value>(line).ok())
                .map(|message| message["params"]["arguments"].clone())
                .filter(|asked| asked["command"].as_str().is_some_and(|command| command.starts_with("effect.") && command != "effect.list"))
                .collect();
            assert_eq!(commands, [json!({ "command": command, "params": params })]);
        }
    }

    #[test]
    fn req_cli_067_what_would_take_2_undos_or_sew_twice_is_refused_and_so_is_what_vectorcraft_refuses() {
        let other = json!([{ "id": "plugin.dev.stitchcraft.satin" }]);
        let cases = [
            (json!([]), json!({ "objects": ["Moon"], "effect": "fill" }), "no object `Moon`"),
            (json!([]), json!({ "objects": [], "effect": "fill" }), "`objects` is to be a list"),
            (json!([]), json!({ "objects": ["vc:2"], "effect": "glue" }), "one of auto, fill, satin, stroke"),
            (json!([]), json!({ "objects": ["vc:2"], "effect": "fill", "settings": 3 }), "`settings` is to be an object"),
            (json!([]), json!({ "objects": ["vc:2"], "effect": "fill", "colour": "red" }), "no argument `colour`"),
            (
                json!([]),
                json!({ "objects": ["vc:2"], "effect": "fill", "settings": { "angle": "not_taken" } }),
                "refused effect.apply: not_taken is no number",
            ),
            (json!([]), json!({ "objects": ["stitchcraft:base"], "effect": "fill" }), "The base layer"),
            (json!([]), json!({ "objects": ["vc:2", "stitchcraft:base"], "effect": "fill" }), "The base layer"),
            (other, json!({ "objects": ["vc:2"], "effect": "fill" }), "sews by another effect, plugin.dev.stitchcraft.satin"),
        ];
        for (effects, arguments, why) in cases {
            let dir = folders("set-refused");
            let program = program_with(&dir, true, &copied(), &effects);
            let answer =
                beside(&dir, &program, "window", &[("tools/call", json!({ "name": "set_open_stitches", "arguments": arguments }))])[0]["result"]
                    .clone();
            assert!(answer["isError"] == true && said(&answer).contains(why), "{why}: {answer}");
        }
    }

    #[test]
    fn req_cli_062_a_vectorcraft_that_stops_is_said_and_the_other_tools_go_on() {
        let dir = folders("stops");
        let program = program(&dir, true, "");
        let leave = json!({ "name": "draw_shape", "arguments": { "kind": "leave" } });
        let answers =
            beside(&dir, &program, "headless", &[("tools/call", leave.clone()), ("tools/call", leave), ("tools/call", json!({ "name": "folders" }))]);
        for answer in &answers[..2] {
            assert!(answer["result"]["isError"] == true && said(&answer["result"]).contains("VectorCraft doesn't answer"), "{answer}");
        }
        assert_eq!(answers[2]["result"]["isError"], false);
        // One whose last answer has no line's end has answered all the same.
        let parting = json!({ "name": "draw_shape", "arguments": { "kind": "parting" } });
        assert_eq!(beside(&dir, &program, "headless", &[("tools/call", parting)])[0]["result"]["parting"], true);
    }

    #[test]
    fn req_cli_062_the_server_does_not_start_without_the_vectorcraft_it_was_asked_for() {
        let dir = folders("no-window");
        let ended = |program: &Path, mode: &str| {
            let args = ["mcp", "--read-root", "in", "--write-root", "out", "--vectorcraft", mode, "--vectorcraft-cli"];
            let mut command = stitchcraft_testkit::reach::case(Command::new(env!("CARGO_BIN_EXE_stitch")));
            let output = command.args(args).arg(program).current_dir(&dir).stdin(Stdio::null()).output().unwrap();
            (output.status.code(), String::from_utf8(output.stderr).unwrap())
        };
        let (status, why) = ended(&program(&dir, false, ""), "window");
        assert!(status == Some(3) && why.contains("has no window open that lets agents in"), "{status:?} {why}");
        let (status, why) = ended(&dir.join("nothing"), "headless");
        assert!(status == Some(3) && why.contains("could not be started"), "{status:?} {why}");
        // `true` ends at once and serves no one.
        let (status, why) = ended(Path::new("true"), "headless");
        let reason = why.split_once("serves no agent: ").map(|(_, reason)| reason.trim());
        assert!(
            status == Some(3) && reason.is_some_and(|reason| reason.starts_with("it has stopped") || reason.starts_with("it takes no message")),
            "{status:?} {why}"
        );
    }
}
