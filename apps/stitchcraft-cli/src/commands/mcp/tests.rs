use stitchcraft_testkit::temp::TempDir;

use super::*;

fn reach(folder: &Path) -> Reach {
    let folder = std::fs::canonicalize(folder).unwrap();
    Reach { read: vec![folder.clone()], write: vec![folder], vectorcraft_cli: None, made: RefCell::default() }
}

/// What the server answers to `input`, one value for each line.
fn answers(input: &[u8]) -> Vec<Value> {
    let mut out = Vec::new();
    serve(&mut &*input, &mut out, &reach(Path::new(".")), &mut None).unwrap();
    String::from_utf8(out).unwrap().lines().map(|line| serde_json::from_str(line).unwrap()).collect()
}

#[test]
fn req_cli_052_a_picture_is_carried_in_base64() {
    // RFC 4648's own examples, and each digit's end of the alphabet.
    for (bytes, text) in [
        (&b""[..], ""),
        (b"f", "Zg=="),
        (&b"foo"[..2], "Zm8="),
        (b"foo", "Zm9v"),
        (b"foob", "Zm9vYg=="),
        (b"foobar", "Zm9vYmFy"),
        (&[0xFB, 0xFF, 0xFE], "+//+"),
    ] {
        assert_eq!(base64(bytes), text);
    }
}

#[test]
fn req_cli_052_messages_that_are_none_are_answered_with_the_protocols_errors() {
    let codes = |input: &[u8]| answers(input).iter().map(|answer| answer["error"]["code"].as_i64().unwrap()).collect::<Vec<_>>();
    // The numbers are JSON-RPC 2.0's.
    assert_eq!(codes(b"not json\n\n{\"id\":1}\n"), [-32700, -32600]);
    assert_eq!(codes(b"{\"jsonrpc\":\"2.0\",\"id\":2,\"method\":\"server/discover\"}"), [-32601]);
    // Notifications, and answers to requests never made, get none.
    let quiet = b"{\"jsonrpc\":\"2.0\",\"method\":\"notifications/initialized\"}\n{\"id\":3,\"result\":{}}\n{\"id\":4,\"error\":{}}\n";
    assert_eq!(answers(quiet), Vec::<Value>::new());
}

#[test]
fn req_cli_052_a_client_that_goes_away_is_no_error_and_a_pipe_that_fails_is() {
    let status = |kind: std::io::ErrorKind| ended(Err(kind.into())).status;
    assert_eq!((status(std::io::ErrorKind::BrokenPipe), status(std::io::ErrorKind::InvalidData)), (Status::Done, Status::Io));
}

#[test]
fn req_cli_052_a_message_past_the_cap_ends_the_server_and_one_of_the_cap_does_not() {
    let cap = usize::try_from(LONGEST).unwrap();
    let ping = b"{\"id\":1,\"method\":\"ping\"}\n";
    let padded = |spaces: usize| [&vec![b' '; spaces][..], ping].concat();
    let fits = [padded(cap - ping.len()), ping.to_vec()].concat();
    assert_eq!(answers(&fits), [json!({ "jsonrpc": "2.0", "id": 1, "result": {} }), json!({ "jsonrpc": "2.0", "id": 1, "result": {} })]);
    let longer = answers(&[padded(cap - ping.len() + 1), ping.to_vec()].concat());
    assert_eq!((longer.len(), longer[0]["error"]["code"].as_i64()), (1, Some(INVALID_REQUEST)));
}

#[test]
fn req_cli_054_only_a_picture_is_traced_with_the_servers_program() {
    let dir = stitchcraft_testkit::temp::TempDir::new("mcp-program");
    let plan = tools::all().into_iter().find(|tool| tool.name == "plan").unwrap();
    let named = |design: &str| {
        let reach = Reach { vectorcraft_cli: Some(PathBuf::from("/opt/vectorcraft-cli")), ..reach(dir.path()) };
        let call = plan.call(&json!({ "design": dir.join(design), "output": dir.join("a.pes") }), &reach).unwrap();
        let crate::cli::Command::Plan(args) = &call.command else { panic!("no plan") };
        args.tracing.vectorcraft_cli.clone()
    };
    assert_eq!((named("a.png"), named("a.svg")), (Some(PathBuf::from("/opt/vectorcraft-cli")), None));
}

#[test]
fn req_cli_052_a_picture_is_as_large_as_an_agent_can_take_in() {
    let tall = |sheet: &str| {
        let png = drawn(&Path::new(env!("CARGO_MANIFEST_DIR")).join("../../conformance/golden/testsheets").join(sheet), None).unwrap();
        u32::from_be_bytes(png[20..24].try_into().unwrap())
    };
    // TS-10B is 180 mm tall, drawn at 4 pixels a millimetre with a margin, and TS-01 is small.
    let (large, small) = (tall("TS-10B.pes"), tall("TS-01.pes"));
    assert!((700..=1000).contains(&large) && small > 300, "{large} {small}");
    assert!(drawn(Path::new("none.pes"), None).is_none());
}

#[test]
fn req_cli_054_a_file_a_call_wrote_is_read_back_until_another_lies_in_its_place() {
    let (own, other) = (TempDir::new("mcp-made"), TempDir::new("mcp-read"));
    let reach = Reach { read: vec![std::fs::canonicalize(other.path()).unwrap()], ..reach(own.path()) };
    let made = own.join("made.pes");
    std::fs::write(&made, b"a design").unwrap();
    assert!(!reach.holds(&made, false) && reach.holds(&made, true));
    reach.keep(&[made.clone(), own.join("not-written.pes")]);
    assert!(reach.holds(&made, false));
    std::fs::write(&made, b"a letter").unwrap();
    assert!(!reach.holds(&made, false), "a person's own file");
}
