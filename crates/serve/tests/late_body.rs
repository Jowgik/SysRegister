//! A request whose body does not come within the read deadline (defects.md row 133; `serve::listen`): the server's own late answer is
//! given its head, so a server can count it and name why, and the connection is closed after it; a server with none answers a bare 408 as
//! before. The deadline is the listener's, not this test's: nothing here waits for a set time. Tests use no assert macro (clippy.toml):
//! each returns `Result<(), String>`.

use contract::refusal::Refusal;
use hyper::{Response, StatusCode};
use serve::listen::{Counts, Limits, Listening, serve, serve_late};
use std::io::{Read, Write};
use std::net::{SocketAddr, TcpStream};
use std::num::NonZeroUsize;
use std::time::Duration;
use tokio::net::TcpListener;
use tokio::runtime::Runtime;

/// The head of a request that promises ten bytes of body, and two of them.
const HALF: &[u8] = b"POST /v1/walls HTTP/1.1\r\nhost: front\r\ncontent-length: 10\r\n\r\n{\"";

fn shown<T: std::fmt::Debug>(failure: T) -> String {
    format!("{failure:?}")
}

/// A runtime and a listener on an address of its own, whose requests are read within a fraction of a second.
fn listening() -> Result<(Runtime, Listening, SocketAddr), String> {
    let runtime = tokio::runtime::Builder::new_multi_thread().worker_threads(1).enable_all().build().map_err(shown)?;
    let listener = runtime.block_on(TcpListener::bind("127.0.0.1:0")).map_err(shown)?;
    let address = listener.local_addr().map_err(shown)?;
    let limits = Limits::new(Duration::from_millis(100), Duration::from_secs(5), Duration::from_millis(10));
    Ok((runtime, Listening::new(listener, String::from("the test's server"), limits, Counts::own(NonZeroUsize::MIN)), address))
}

/// What the server sends to `HALF` until it closes the connection.
fn answered(address: SocketAddr) -> Result<String, String> {
    let mut stream = TcpStream::connect(address).map_err(shown)?;
    stream.write_all(HALF).map_err(shown)?;
    let mut reply = String::new();
    let _read = stream.read_to_string(&mut reply).map_err(shown)?;
    Ok(reply)
}

/// The late answer is given the request's method and path, and what it answers is sent and the connection closed.
#[test]
fn correct_a_body_that_comes_too_late_is_answered_by_the_server_and_its_connection_closed() -> Result<(), String> {
    let (runtime, listening, address) = listening()?;
    let _served = runtime.spawn(serve_late(listening, 1_024, |_request| async { Response::new(String::from("served")) }, |head| async move {
        let mut response = Response::new(format!("{} {} late", head.method, head.uri.path()));
        *response.status_mut() = StatusCode::REQUEST_TIMEOUT;
        response
    }));
    let reply = answered(address)?;
    if reply.starts_with("HTTP/1.1 408 ") && reply.contains("connection: close") && reply.ends_with("POST /v1/walls late") {
        Ok(())
    } else {
        Err(format!("a late body: want a 408 that closes the connection with the server's own words, got {reply:?}"))
    }
}

/// A server that gives no late answer of its own answers a bare 408 and closes the connection, as it did before one could be given.
#[test]
fn compatible_a_server_with_no_late_answer_still_answers_a_bare_408() -> Result<(), String> {
    let (runtime, listening, address) = listening()?;
    let _served = runtime.spawn(serve(listening, 1_024, |_request| async { Response::new(String::from("served")) }));
    let reply = answered(address)?;
    if reply.starts_with("HTTP/1.1 408 ") && reply.contains("connection: close") && reply.ends_with("\r\n\r\n") {
        Ok(())
    } else {
        Err(format!("a late body: want a bare 408 that closes the connection, got {reply:?}"))
    }
}

/// The front names a late body by a code of its own, with the status it answered before.
#[test]
fn correct_a_late_body_is_refused_jg1599_with_status_408() -> Result<(), String> {
    if Refusal::BodySlow.code() == "JG1599" && Refusal::BodySlow.status() == StatusCode::REQUEST_TIMEOUT {
        Ok(())
    } else {
        Err(format!("a late body: want JG1599 at 408, got {} at {}", Refusal::BodySlow.code(), Refusal::BodySlow.status()))
    }
}
