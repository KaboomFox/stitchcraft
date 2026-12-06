//! VectorCraft's control channel: JSON lines over a loopback socket, one request and one reply a line
//! (VectorCraft's `docs/control-protocol.md`), opened with the app's control token where the app asks for one
//! (REQ-VC-038).
//!
//! **Why.** From 0.25 the app answers nothing on a connection before it has authenticated: every request gets
//! `"authentication required"` until the connection's first line is `auth` with the app's token. VectorCraft
//! documents the token at its tag v0.25.2: `docs/control-protocol.md` gives the `auth` line and its 2 replies,
//! `docs/mcp.md` (Connect to the desktop app) starts the app with a private token file, and `vectorcraft
//! --help` names the variable `VECTORCRAFT_CONTROL_TOKEN_FILE` beside `--control-token-file`. The gate runs
//! this client against every release, pre-release, the `release` branch and `main`, so it drives the
//! releases from before 0.25 too.
//!
//! **How it tells them apart.** By the app's answer, never by a version number: the `release` branch and
//! `main` have none to compare. Every app is started with a token of the run's own in a private file, named
//! by the variable, which an app from before 0.25 does not read. A command-line option would stop it: such an
//! app takes an unknown option for a file to open. Each connection then sends `auth` first:
//!
//! - `{"ok": true, "result": {"authenticated": true}}`: the app asks for the token and took it.
//! - the error `"authentication required"`: the app refused the token, and the client stops with an error
//!   that says so ([`REFUSED`]).
//! - any other error: the app has no `auth` request, as before 0.25. Its documentation of then says a client
//!   that gets an error reconnects, so the client opens a new connection and sends its requests on it. The
//!   window records it ([`Opened::BeforeAuthentication`]), and a later `"authentication required"` is said
//!   plainly as well.
//!
//! The token is 32 bytes from the system's random source, new for each window, kept in a folder only its user
//! may read, outside the folder whose files CI keeps ([`crate::OUT`]), and removed with the window. No message
//! of this module holds it.

use std::fs::{DirBuilder, OpenOptions};
use std::io::{BufRead, BufReader, Read, Write};
use std::net::{Ipv4Addr, TcpStream};
use std::path::{Path, PathBuf};
use std::time::Duration;

use serde_json::{Value, json};

/// VectorCraft's variable that names the file its control token is in (`vectorcraft --help`, from 0.25).
pub const TOKEN_FILE: &str = "VECTORCRAFT_CONTROL_TOKEN_FILE";
/// VectorCraft's variable that holds the token itself. The window removes it from the app's environment, so
/// that the app reads the file.
pub const TOKEN: &str = "VECTORCRAFT_CONTROL_TOKEN";
/// The error the app answers a request with before its connection has authenticated, and an `auth` with the
/// wrong token (VectorCraft's `docs/control-protocol.md`, from 0.25).
pub const REFUSED: &str = "authentication required";
/// The `id` of the `auth` request, as VectorCraft's `docs/control-protocol.md` writes it.
const AUTH_ID: &str = "auth";
/// The token's length in bytes: 64 hexadecimal digits, as the app's token has.
const TOKEN_BYTES: usize = 32;

/// A control token of the run's own, in a file only its user may read. Removed when dropped.
pub struct Token {
    value: String,
    folder: PathBuf,
    file: PathBuf,
}

impl Token {
    /// A new random token, written to a new private folder in the system's temporary folder.
    pub fn new() -> Result<Token, String> {
        let bytes = random::<TOKEN_BYTES>()?;
        let value: String = bytes.iter().map(|byte| format!("{byte:02x}")).collect();
        let name: String = random::<8>()?.iter().map(|byte| format!("{byte:02x}")).collect();
        let folder = std::env::temp_dir().join(format!("stitchcraft-control-{name}"));
        private_folder(&folder)?;
        let token = Token { value, file: folder.join("control.token"), folder };
        private_file(&token.file, &token.value)?;
        Ok(token)
    }

    /// The file the token is in, which [`TOKEN_FILE`] names to the app.
    pub fn file(&self) -> &Path {
        &self.file
    }

    /// The `auth` request that sends the token, as one line.
    fn request(&self) -> String {
        json!({"id": AUTH_ID, "method": "auth", "params": {"token": self.value}}).to_string()
    }
}

impl std::fmt::Debug for Token {
    /// The file, never the token.
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "Token({})", self.file.display())
    }
}

impl Drop for Token {
    fn drop(&mut self) {
        // Nothing else is in the folder, and a folder left in the temporary folder holds a token no app uses.
        let _ = std::fs::remove_dir_all(&self.folder);
    }
}

/// `N` bytes from the system's random source.
fn random<const N: usize>() -> Result<[u8; N], String> {
    let mut bytes = [0; N];
    std::fs::File::open("/dev/urandom")
        .and_then(|mut source| source.read_exact(&mut bytes))
        .map_err(|e| format!("random bytes for the control token: {e}"))?;
    Ok(bytes)
}

#[cfg(unix)]
fn private_folder(folder: &Path) -> Result<(), String> {
    use std::os::unix::fs::DirBuilderExt;
    DirBuilder::new().mode(0o700).create(folder).map_err(|e| format!("{}: {e}", folder.display()))
}

#[cfg(unix)]
fn private_file(file: &Path, text: &str) -> Result<(), String> {
    use std::os::unix::fs::OpenOptionsExt;
    let mut written = OpenOptions::new().write(true).create_new(true).mode(0o600).open(file).map_err(|e| format!("{}: {e}", file.display()))?;
    written.write_all(text.as_bytes()).map_err(|e| format!("{}: {e}", file.display()))
}

#[cfg(not(unix))]
fn private_folder(folder: &Path) -> Result<(), String> {
    let _ = DirBuilder::new();
    Err(format!("{}: the window probe keeps its control token on Linux only", folder.display()))
}

#[cfg(not(unix))]
fn private_file(file: &Path, _: &str) -> Result<(), String> {
    let _ = OpenOptions::new();
    Err(format!("{}: the window probe keeps its control token on Linux only", file.display()))
}

/// How the app took the connection's `auth`.
#[derive(Debug, PartialEq, Eq)]
pub enum Opened {
    /// It asks for the token and took it (VectorCraft 0.25 and later).
    Authenticated,
    /// It has no `auth` request (before 0.25): its answer, an error, and the connection is a new one.
    BeforeAuthentication(String),
}

/// Why a call has no result.
#[derive(Debug, PartialEq, Eq)]
pub enum Failure {
    /// The app closed the connection without answering.
    Closed,
    /// What went wrong, in words.
    Said(String),
}

/// An open control channel.
pub struct Channel {
    reader: BufReader<TcpStream>,
    next: u64,
    /// Whether the connection authenticated, for the words of an error.
    authenticated: bool,
}

impl Channel {
    /// Opens the channel on the connection `stream` to the app on `port`, with `token`, each reply waited for
    /// up to `wait`.
    pub fn open(stream: TcpStream, port: u16, token: &Token, wait: Duration) -> Result<(Channel, Opened), String> {
        let mut reader = lines_of(stream, wait)?;
        let reply = exchange(&mut reader, &token.request()).map_err(|e| format!("auth: {e}"))?;
        let Some(reply) = reply else {
            return Err("auth: the app closed its control channel without answering".into());
        };
        let error = reply.get("error").map(|error| error.as_str().map_or_else(|| error.to_string(), str::to_string));
        match (reply.get("ok").and_then(Value::as_bool), error) {
            (Some(true), _) if reply.pointer("/result/authenticated") == Some(&json!(true)) => {
                Ok((Channel { reader, next: 1, authenticated: true }, Opened::Authenticated))
            }
            (Some(false), Some(error)) if error == REFUSED => {
                Err(format!("auth: the app refused the control token that {TOKEN_FILE} names: it answered \"{REFUSED}\""))
            }
            (Some(false), Some(error)) => {
                let stream = TcpStream::connect((Ipv4Addr::LOCALHOST, port)).map_err(|e| format!("reconnecting after auth: {e}"))?;
                let channel = Channel { reader: lines_of(stream, wait)?, next: 1, authenticated: false };
                Ok((channel, Opened::BeforeAuthentication(error)))
            }
            _ => Err(format!("auth: an answer the protocol does not give: {reply}")),
        }
    }

    /// Calls `method` with `params`: its result, or why there is none.
    pub fn call(&mut self, method: &str, params: Value) -> Result<Value, Failure> {
        let id = self.next;
        self.next += 1;
        let request = json!({"id": id, "method": method, "params": params}).to_string();
        let reply = exchange(&mut self.reader, &request).map_err(|e| Failure::Said(format!("{method}: {e}")))?.ok_or(Failure::Closed)?;
        if reply.get("id") != Some(&json!(id)) {
            return Err(Failure::Said(format!("{method}: the reply is to another request: {reply}")));
        }
        match reply.get("ok").and_then(Value::as_bool) {
            Some(true) => Ok(reply.get("result").cloned().unwrap_or(Value::Null)),
            _ => match reply.get("error") {
                Some(Value::String(error)) if error == REFUSED && !self.authenticated => Err(Failure::Said(format!(
                    "{method}: the app answered \"{REFUSED}\" on a connection it took without a token: it asks for one, \
                     though it did not know the `auth` request"
                ))),
                Some(error) => Err(Failure::Said(format!("{method}: {error}"))),
                None => Err(Failure::Said(format!("{method}: {reply}"))),
            },
        }
    }
}

/// `stream`, read a line at a time, each line waited for up to `wait`.
fn lines_of(stream: TcpStream, wait: Duration) -> Result<BufReader<TcpStream>, String> {
    stream.set_read_timeout(Some(wait)).map_err(|e| e.to_string())?;
    Ok(BufReader::new(stream))
}

/// Sends `line` and reads the reply: `None` when the app closed the connection instead.
fn exchange(reader: &mut BufReader<TcpStream>, line: &str) -> Result<Option<Value>, String> {
    writeln!(reader.get_mut(), "{line}").and_then(|()| reader.get_mut().flush()).map_err(|e| e.to_string())?;
    let mut reply = String::new();
    reader.read_line(&mut reply).map_err(|e| format!("no answer ({e})"))?;
    if reply.is_empty() {
        return Ok(None);
    }
    serde_json::from_str(&reply).map(Some).map_err(|e| format!("{e}: {}", reply.trim()))
}

#[cfg(test)]
mod tests {
    use std::net::TcpListener;
    use std::thread::JoinHandle;

    use super::*;

    const WAIT: Duration = Duration::from_secs(10);

    /// A stand-in for the app: a listener on a free loopback port, and a thread that serves `connections`
    /// connections in turn, each by `serve`, which reads a line and answers it, or closes the connection
    /// with `None`. The thread gives back every request it read.
    fn stand_in(connections: usize, serve: impl Fn(usize, &Value) -> Option<Value> + Send + 'static) -> (u16, JoinHandle<Vec<Value>>) {
        let listener = TcpListener::bind((Ipv4Addr::LOCALHOST, 0)).unwrap();
        let port = listener.local_addr().unwrap().port();
        let thread = std::thread::spawn(move || {
            let mut read = Vec::new();
            for connection in 0..connections {
                let (stream, _) = listener.accept().unwrap();
                let mut lines = BufReader::new(stream);
                loop {
                    let mut line = String::new();
                    if lines.read_line(&mut line).unwrap() == 0 {
                        break;
                    }
                    let request: Value = serde_json::from_str(&line).unwrap();
                    let answer = serve(connection, &request);
                    read.push(request);
                    let Some(answer) = answer else { break };
                    writeln!(lines.get_mut(), "{answer}").unwrap();
                }
            }
            read
        });
        (port, thread)
    }

    fn connect(port: u16) -> TcpStream {
        TcpStream::connect((Ipv4Addr::LOCALHOST, port)).unwrap()
    }

    fn inspected(id: &Value) -> Value {
        json!({"id": id, "ok": true, "result": {"documents": [{"title": "Lakeside"}]}})
    }

    #[test]
    fn req_vc_038_a_token_is_64_hexadecimal_digits_in_a_file_only_its_user_reads_and_goes_with_its_window() {
        let token = Token::new().unwrap();
        let other = Token::new().unwrap();
        let written = std::fs::read_to_string(token.file()).unwrap();
        assert_eq!(written.len(), 64);
        assert!(written.bytes().all(|byte| byte.is_ascii_digit() || (b'a'..=b'f').contains(&byte)), "{}", written.len());
        assert_ne!(written, std::fs::read_to_string(other.file()).unwrap());
        assert!(!format!("{token:?}").contains(&written));
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            let mode = |path: &Path| std::fs::metadata(path).unwrap().permissions().mode() & 0o777;
            assert_eq!(mode(token.file()), 0o600);
            assert_eq!(mode(token.file().parent().unwrap()), 0o700);
        }
        let folder = token.file().parent().unwrap().to_path_buf();
        drop(token);
        assert!(!folder.exists());
    }

    #[test]
    fn req_vc_038_the_client_authenticates_first_where_the_app_asks_for_it() {
        let token = Token::new().unwrap();
        let expected = std::fs::read_to_string(token.file()).unwrap();
        // As VectorCraft 0.25 answers: nothing but `auth` with the token in the file before it, then requests.
        let (port, thread) = stand_in(1, move |_, request| {
            let authenticated = request["method"] == "auth" && request["params"]["token"] == json!(expected);
            match request["method"].as_str() {
                Some("auth") if authenticated => Some(json!({"id": request["id"], "ok": true, "result": {"authenticated": true}})),
                Some("ui.inspect") => Some(inspected(&request["id"])),
                _ => Some(json!({"id": request["id"], "ok": false, "error": REFUSED})),
            }
        });
        let (mut channel, opened) = Channel::open(connect(port), port, &token, WAIT).unwrap();
        assert_eq!(opened, Opened::Authenticated);
        assert_eq!(channel.call("ui.inspect", json!({})).unwrap()["documents"][0]["title"], "Lakeside");
        drop(channel);
        let read = thread.join().unwrap();
        assert_eq!(read.len(), 2);
        assert_eq!(read[0], json!({"id": "auth", "method": "auth", "params": {"token": std::fs::read_to_string(token.file()).unwrap()}}));
        assert_eq!(read[1], json!({"id": 1, "method": "ui.inspect", "params": {}}));
    }

    #[test]
    fn req_vc_038_a_refused_token_is_said_plainly_and_never_shown() {
        let token = Token::new().unwrap();
        let secret = std::fs::read_to_string(token.file()).unwrap();
        // An app that took another token: it refuses this one and closes the connection.
        let (port, thread) = stand_in(1, |_, request| {
            assert_eq!(request["method"], "auth");
            Some(json!({"id": request["id"], "ok": false, "error": REFUSED}))
        });
        let error = Channel::open(connect(port), port, &token, WAIT).err().unwrap();
        assert_eq!(error, format!("auth: the app refused the control token that {TOKEN_FILE} names: it answered \"{REFUSED}\""));
        assert!(!error.contains(&secret));
        assert_eq!(thread.join().unwrap().len(), 1);
    }

    #[test]
    fn req_vc_038_a_release_before_authentication_is_driven_on_a_new_connection() {
        let token = Token::new().unwrap();
        // As VectorCraft 0.24 answers: an error for a request it does not have, after which it closes the
        // connection, and no authentication.
        let (port, thread) = stand_in(2, |connection, request| match (connection, request["method"].as_str()) {
            (0, Some("auth")) => Some(json!({"id": request["id"], "ok": false, "error": "unknown method `auth`"})),
            (0, _) => None,
            (_, Some("ui.inspect")) => Some(inspected(&request["id"])),
            _ => Some(json!({"id": request["id"], "ok": false, "error": "unexpected"})),
        });
        let (mut channel, opened) = Channel::open(connect(port), port, &token, WAIT).unwrap();
        assert_eq!(opened, Opened::BeforeAuthentication("unknown method `auth`".into()));
        assert_eq!(channel.call("ui.inspect", json!({})).unwrap()["documents"][0]["title"], "Lakeside");
        drop(channel);
        let methods: Vec<Value> = thread.join().unwrap().iter().map(|request| request["method"].clone()).collect();
        assert_eq!(methods, [json!("auth"), json!("ui.inspect")]);
    }

    #[test]
    fn req_vc_038_an_app_that_asks_for_a_token_on_a_connection_taken_without_one_is_said_plainly() {
        let token = Token::new().unwrap();
        let (port, thread) = stand_in(2, |connection, request| match connection {
            0 => Some(json!({"id": request["id"], "ok": false, "error": "too many connections"})),
            _ => Some(json!({"id": request["id"], "ok": false, "error": REFUSED})),
        });
        let (mut channel, opened) = Channel::open(connect(port), port, &token, WAIT).unwrap();
        assert_eq!(opened, Opened::BeforeAuthentication("too many connections".into()));
        let Err(Failure::Said(said)) = channel.call("ui.inspect", json!({})) else { panic!("an answer") };
        assert!(said.starts_with(&format!("ui.inspect: the app answered \"{REFUSED}\" on a connection it took without a token")), "{said}");
        drop(channel);
        thread.join().unwrap();
    }

    #[test]
    fn req_vc_038_an_app_that_closes_the_connection_at_auth_or_answers_otherwise_is_an_error() {
        let token = Token::new().unwrap();
        let (port, thread) = stand_in(2, |connection, request| match connection {
            0 => None,
            _ => Some(json!({"id": request["id"], "ok": true, "result": {"authenticated": false}})),
        });
        assert_eq!(Channel::open(connect(port), port, &token, WAIT).err().unwrap(), "auth: the app closed its control channel without answering");
        let error = Channel::open(connect(port), port, &token, WAIT).err().unwrap();
        assert_eq!(error, r#"auth: an answer the protocol does not give: {"id":"auth","ok":true,"result":{"authenticated":false}}"#);
        thread.join().unwrap();
    }

    #[test]
    fn a_call_is_answered_by_its_own_reply_and_says_why_it_has_none() {
        let token = Token::new().unwrap();
        let (port, thread) = stand_in(1, |_, request| match request["method"].as_str() {
            Some("auth") => Some(json!({"id": request["id"], "ok": true, "result": {"authenticated": true}})),
            Some("a") => Some(json!({"id": 99, "ok": true, "result": 1})),
            Some("b") => Some(json!({"id": request["id"], "ok": false, "error": "no such thing"})),
            Some("c") => Some(json!({"id": request["id"], "ok": false})),
            Some("d") => Some(json!({"id": request["id"], "ok": true})),
            _ => None,
        });
        let (mut channel, _) = Channel::open(connect(port), port, &token, WAIT).unwrap();
        assert_eq!(channel.call("a", json!({})), Err(Failure::Said(r#"a: the reply is to another request: {"id":99,"ok":true,"result":1}"#.into())));
        assert_eq!(channel.call("b", json!({})), Err(Failure::Said(r#"b: "no such thing""#.into())));
        assert_eq!(channel.call("c", json!({})), Err(Failure::Said(r#"c: {"id":3,"ok":false}"#.into())));
        assert_eq!(channel.call("d", json!({})), Ok(Value::Null));
        assert_eq!(channel.call("e", json!({})), Err(Failure::Closed));
        thread.join().unwrap();
    }
}
