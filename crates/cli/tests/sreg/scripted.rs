//! What the tests of the `sreg` binary stand on: a server on this machine that answers each request with the next reply of its script and
//! keeps what it was asked, and a run of the binary with a user's folder of its own.

use base::id;
use serde_json::Value;
use std::collections::VecDeque;
use std::io::{BufRead, BufReader, Read, Write};
use std::net::{SocketAddr, TcpListener, TcpStream};
use std::path::PathBuf;
use std::process::{Command, Stdio};
use std::thread::JoinHandle;
use support::failure::Failure;

/// The request a test ends its server with.
const ENDS: &str = "END";

/// How a scripted reply's body is sent.
#[derive(Debug, Clone)]
pub(crate) enum Sent {
    /// Whole, under its length.
    Whole,
    /// In two chunks, as a proxy sends a body it did not measure.
    Chunked,
    /// Its first half under the length of the whole, then the connection closed.
    Cut,
}

/// One reply of a script.
#[derive(Debug, Clone)]
pub(crate) struct Says {
    pub(crate) status: u16,
    pub(crate) body: Value,
    pub(crate) sent: Sent,
}

impl Says {
    /// `body` under `status`, sent whole.
    pub(crate) const fn whole(status: u16, body: Value) -> Self {
        Self { status, body, sent: Sent::Whole }
    }

    /// The reply's bytes.
    fn bytes(&self) -> Vec<u8> {
        let text = self.body.to_string();
        let (first, rest) = text.as_bytes().split_at(text.len().div_euclid(2));
        let head = format!("HTTP/1.1 {} Scripted\r\ncontent-type: application/json\r\nconnection: close\r\n", self.status);
        let whole_length = format!("Content-Length: {}\r\n\r\n", text.len());
        let (opened, closed) = (format!("{:x}\r\n", first.len()), format!("\r\n{:x};part=2\r\n", rest.len()));
        match self.sent {
            Sent::Whole => [head.as_bytes(), whole_length.as_bytes(), first, rest].concat(),
            Sent::Cut => [head.as_bytes(), whole_length.as_bytes(), first].concat(),
            Sent::Chunked => [head.as_bytes(), b"Transfer-Encoding: chunked\r\n\r\n", opened.as_bytes(), first, closed.as_bytes(), rest, b"\r\n0\r\n\r\n"].concat(),
        }
    }
}

/// One request a server was asked: its first line, its headers and its body.
#[derive(Debug, Clone)]
pub(crate) struct Heard {
    pub(crate) line: String,
    pub(crate) headers: Vec<(String, String)>,
    pub(crate) body: String,
}

impl Heard {
    /// The request read from `stream`.
    fn of(stream: &mut BufReader<TcpStream>) -> Result<Self, Failure> {
        let mut line = String::new();
        let _read = stream.read_line(&mut line)?;
        let mut headers = Vec::new();
        let mut length = 0_u64;
        loop {
            let mut held = String::new();
            let _header = stream.read_line(&mut held)?;
            let Some((name, value)) = held.trim_end().split_once(": ") else { break };
            if name == "content-length" {
                length = value.parse()?;
            }
            headers.push((name.to_owned(), value.to_owned()));
        }
        let mut body = String::new();
        let _body = stream.take(length).read_to_string(&mut body)?;
        Ok(Self { line: line.trim_end().to_owned(), headers, body })
    }

    /// The value of the header `name`; every value it was sent with, so a header sent twice is seen.
    pub(crate) fn header(&self, name: &str) -> Vec<&str> {
        self.headers.iter().filter(|(held, _value)| held == name).map(|(_name, value)| value.as_str()).collect()
    }

    /// The body as JSON.
    pub(crate) fn json(&self) -> Result<Value, Failure> {
        serde_json::from_str(&self.body).map_err(|why| Failure::from(why).within(self))
    }
}

/// A server on this machine that answers by its script. A request past the script's end is answered 500, which no verb takes.
pub(crate) struct Scripted {
    address: SocketAddr,
    serving: JoinHandle<Result<Vec<Heard>, Failure>>,
}

impl Scripted {
    /// The server answering with `script`, in order.
    pub(crate) fn of(script: Vec<Says>) -> Result<Self, Failure> {
        let listener = TcpListener::bind("127.0.0.1:0")?;
        let address = listener.local_addr()?;
        let serving = std::thread::spawn(move || {
            let mut left = VecDeque::from(script);
            let mut asked = Vec::new();
            loop {
                let (stream, _peer) = listener.accept()?;
                let mut stream = BufReader::new(stream);
                let heard = Heard::of(&mut stream)?;
                if heard.line.starts_with(ENDS) {
                    return Ok(asked);
                }
                asked.push(heard);
                let reply = match left.pop_front() {
                    Some(says) => says,
                    None => Says::whole(500, serde_json::json!({"error": "past the script's end"})),
                };
                stream.get_mut().write_all(&reply.bytes())?;
            }
        });
        Ok(Self { address, serving })
    }

    /// The server's address.
    pub(crate) fn url(&self) -> String {
        format!("http://{}", self.address)
    }

    /// The server ended, and every request it was asked, in order.
    pub(crate) fn heard(self) -> Result<Vec<Heard>, Failure> {
        let mut last = TcpStream::connect(self.address)?;
        last.write_all(format!("{ENDS} / HTTP/1.1\r\n\r\n").as_bytes())?;
        match self.serving.join() {
            Ok(heard) => heard,
            Err(_panicked) => Err(Failure::missing("end of the scripted server", &self.address)),
        }
    }
}

/// One run of `sreg`: whether it exited 0, and what it printed on stdout and stderr.
#[derive(Debug)]
pub(crate) struct Ran {
    pub(crate) success: bool,
    pub(crate) out: String,
    pub(crate) err: String,
}

impl Ran {
    /// The JSON a run that exited 0 printed.
    pub(crate) fn json(&self) -> Result<Value, Failure> {
        if self.success { serde_json::from_str(&self.out).map_err(|why| Failure::from(why).within(self)) } else { Err(Failure::missing("success of sreg", self)) }
    }

    /// The message of a run that must have exited nonzero with `code` on the last line of stderr.
    pub(crate) fn failed(&self, code: &str) -> Result<String, Failure> {
        let told = self.err.lines().last().ok_or_else(|| Failure::missing("failure on stderr", self))?;
        let err: Value = serde_json::from_str(told).map_err(|why| Failure::from(why).within(self))?;
        if !self.success && err.get("code").and_then(Value::as_str) == Some(code) {
            err.get("message").and_then(Value::as_str).map(String::from).ok_or_else(|| Failure::missing("message", self))
        } else {
            Err(Failure::unequal("the code of an exit that is not 0", code, self))
        }
    }

    /// Whether either stream holds `text`.
    pub(crate) fn shows(&self, text: &str) -> bool {
        self.out.contains(text) || self.err.contains(text)
    }
}

/// A user of this machine: a folder of their own, where the command keeps their session.
pub(crate) struct User {
    pub(crate) home: PathBuf,
}

impl User {
    pub(crate) fn new() -> Result<Self, Failure> {
        let home = std::env::temp_dir().join(format!("sreg-cli-{}", id::issue()));
        std::fs::create_dir(&home).map_err(|why| Failure::file(&home, why))?;
        Ok(Self { home })
    }

    /// The session file of this user.
    pub(crate) fn session(&self) -> PathBuf {
        let folder = if cfg!(windows) { self.home.join("sreg") } else { self.home.join(".config").join("sreg") };
        folder.join("session.json")
    }

    /// A file of this user's holding `text`: its path.
    pub(crate) fn file(&self, name: &str, text: &str) -> Result<String, Failure> {
        let path = self.home.join(name);
        std::fs::write(&path, text).map_err(|why| Failure::file(&path, why))?;
        path.to_str().map(String::from).ok_or_else(|| Failure::missing("text in a file's path", &path))
    }

    /// `sreg` run by this user with `args`, the variables `set` and `typed` on stdin. No variable of the test's own names a key, a front
    /// or other roots than the system's.
    pub(crate) fn runs(&self, args: &[&str], set: &[(&str, &str)], typed: &str) -> Result<Ran, Failure> {
        let mut child = Command::new(env!("CARGO_BIN_EXE_sreg"))
            .args(args)
            .env("HOME", &self.home)
            .env("APPDATA", &self.home)
            .env_remove("SREG_SECRET_KEY")
            .env_remove("SREG_URL")
            .env_remove("SSL_CERT_FILE")
            .env_remove("SSL_CERT_DIR")
            .envs(set.iter().copied())
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()?;
        let mut input = child.stdin.take().ok_or_else(|| Failure::missing("stdin", &child))?;
        input.write_all(typed.as_bytes())?;
        drop(input);
        let output = child.wait_with_output()?;
        Ok(Ran { success: output.status.success(), out: std::str::from_utf8(&output.stdout)?.to_owned(), err: std::str::from_utf8(&output.stderr)?.to_owned() })
    }

    /// `sreg` run by this user with `args` alone.
    pub(crate) fn run(&self, args: &[&str]) -> Result<Ran, Failure> {
        self.runs(args, &[], "")
    }
}

impl Drop for User {
    fn drop(&mut self) {
        let _removed = std::fs::remove_dir_all(&self.home);
    }
}
