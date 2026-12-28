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
    let mut server = stitchcraft_testkit::reach::case(Command::new(env!("CARGO_BIN_EXE_stitch")))
        .args(["mcp", "--read-root", "in", "--write-root", "out"])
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
            "expand",
            "lettering",
            "font_sample",
            "testsheet",
            "inspect",
            "preview",
            "convert",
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
    assert_eq!((&of("auto")["type"], &of("format")["enum"]), (&json!("boolean"), &json!(["pes", "dst"])));
    assert_eq!((&of("set")["type"], &of("design")["type"], &of("size")["type"]), (&json!("array"), &json!("string"), &json!(["string", "number"])));
    assert!(of("design")["description"].is_string() && listed[7]["inputSchema"]["properties"]["scale"]["default"].is_string());
    let read_only: Vec<&str> = (listed.as_array().unwrap().iter())
        .filter(|tool| tool["annotations"]["readOnlyHint"] == true)
        .map(|tool| tool["name"].as_str().unwrap())
        .collect();
    assert_eq!(read_only, ["folders", "inspect", "profiles", "describe", "explain"]);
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
