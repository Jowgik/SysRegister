//! The command's one HTTP request (`cli::http::Front::send`) against a front that keeps silent: it is given up within the front's own
//! limits (`serve::listen::Limits::SERVER`) and refused `FrontUnreached` (JG1607), so no command waits without end. The silent front is a
//! listener that never accepts: the system completes the handshake, and nothing reads the request or answers it. Each test waits the
//! limit it holds, 20 seconds for a request no one reads and 130 for an answer that never comes. Tests use no assert macro
//! (clippy.toml): each returns `Result<(), Failure>`.

use cli::http::Front;
use serde_json::Value;
use serve::listen::Limits;
use std::net::TcpListener;
use std::sync::mpsc;
use std::time::Duration;
use support::failure::Failure;

/// A request with `body` to a silent front, which must be refused JG1607 before `longest` has passed.
fn refused_within(longest: Duration, body: Option<Value>) -> Result<(), Failure> {
    let silent = TcpListener::bind("127.0.0.1:0")?;
    let url = format!("http://{}", silent.local_addr()?);
    let (tells, told) = mpsc::channel();
    let _asking = std::thread::spawn(move || {
        let answer = Front::at(&url).and_then(|front| front.send("POST", "/", None, body.as_ref()));
        tells.send(answer.map(|reply| reply.status()).map_err(|failure| failure.code()))
    });
    let answer = told.recv_timeout(longest);
    drop(silent);
    match answer {
        Ok(Err("JG1607")) => Ok(()),
        other => Err(Failure::unequal("the front's silence refused in time", "JG1607", &other).within(&longest)),
    }
}

/// An answer that never comes is given up once the front would have closed the silent connection.
#[test]
fn correct_a_front_that_never_answers_is_given_up() -> Result<(), Failure> {
    let longest = Limits::SERVER.idle().checked_add(Limits::SERVER.read()).ok_or_else(|| Failure::overflow("the sum of the two limits"))?;
    refused_within(longest, None)
}

/// A request larger than the connection's buffers, which no one reads, is given up once the front would have read it whole.
#[test]
fn correct_a_front_that_never_reads_is_given_up() -> Result<(), Failure> {
    refused_within(Limits::SERVER.idle(), Some(Value::String("a".repeat(67_108_864))))
}
