//! Reads one HTTP/1.1 reply: its status, and its body by the length, the chunks or the close its head names. A server behind a proxy
//! answers in chunks, and one over TLS may close without a word, so the body's end is read from the head and never guessed.

use crate::http::unanswered::Broken;
use std::io::{BufRead, Read as _};

/// Why a reply was not read.
#[derive(Debug)]
pub enum Unread {
    /// The exchange failed.
    Broken(Broken),
    /// What came is not a whole HTTP reply.
    NotHttp,
}

impl From<std::io::Error> for Unread {
    fn from(why: std::io::Error) -> Self {
        Self::Broken(Broken::from(why))
    }
}

/// How a reply's body ends.
#[derive(Debug)]
pub enum Framing {
    /// After this many bytes.
    Length(u64),
    /// After its last chunk.
    Chunked,
    /// When the server closes the connection.
    Closed,
}

/// One line of the head or of a chunk's frame, without its end.
fn line(from: &mut impl BufRead) -> Result<String, Unread> {
    let mut held = Vec::new();
    let _read = from.read_until(b'\n', &mut held)?;
    let text = held.strip_suffix(b"\r\n").ok_or(Unread::NotHttp)?;
    std::str::from_utf8(text).map(String::from).map_err(|_not_text| Unread::NotHttp)
}

/// The status a reply's first line names.
fn status_of(first: &str) -> Result<u16, Unread> {
    let (version, rest) = first.split_once(' ').ok_or(Unread::NotHttp)?;
    if !version.starts_with("HTTP/1.") {
        return Err(Unread::NotHttp);
    }
    let code = match rest.split_once(' ') {
        Some((code, _reason)) => code,
        None => rest,
    };
    code.parse::<u16>().map_err(|_not_a_status| Unread::NotHttp)
}

/// How the body ends, from the headers up to the empty line that ends them. Chunks outrank a length (RFC 9112 section 6.3).
fn framing(from: &mut impl BufRead) -> Result<Framing, Unread> {
    let mut framing = Framing::Closed;
    loop {
        let held = line(from)?;
        if held.is_empty() {
            return Ok(framing);
        }
        let (name, value) = held.split_once(':').ok_or(Unread::NotHttp)?;
        let value = value.trim();
        if name.eq_ignore_ascii_case("transfer-encoding") {
            if !value.eq_ignore_ascii_case("chunked") {
                return Err(Unread::NotHttp);
            }
            framing = Framing::Chunked;
        } else if name.eq_ignore_ascii_case("content-length") && !matches!(framing, Framing::Chunked) {
            framing = Framing::Length(value.parse::<u64>().map_err(|_not_a_length| Unread::NotHttp)?);
        }
    }
}

/// `length` bytes onto the end of `body`; fewer, when the connection ended, is no whole reply.
fn whole(from: &mut impl BufRead, length: u64, body: &mut Vec<u8>) -> Result<(), Unread> {
    let read = from.take(length).read_to_end(body)?;
    if u64::try_from(read).is_ok_and(|read| read == length) { Ok(()) } else { Err(Unread::NotHttp) }
}

/// The chunks of a body up to the last, and the trailer after it.
fn chunks(from: &mut impl BufRead) -> Result<Vec<u8>, Unread> {
    let mut body = Vec::new();
    loop {
        let size = line(from)?;
        let digits = match size.split_once(';') {
            Some((digits, _extension)) => digits,
            None => size.as_str(),
        };
        let length = u64::from_str_radix(digits.trim(), 16).map_err(|_not_a_length| Unread::NotHttp)?;
        if length == 0 {
            while !line(from)?.is_empty() {}
            return Ok(body);
        }
        whole(from, length, &mut body)?;
        if !line(from)?.is_empty() {
            return Err(Unread::NotHttp);
        }
    }
}

/// The reply read from `from`: its status and its body.
pub(super) fn reply(from: &mut impl BufRead) -> Result<(u16, Vec<u8>), Unread> {
    let status = status_of(&line(from)?)?;
    let body = match framing(from)? {
        Framing::Length(length) => {
            let mut body = Vec::new();
            whole(from, length, &mut body)?;
            body
        }
        Framing::Chunked => chunks(from)?,
        Framing::Closed => {
            let mut body = Vec::new();
            let _read = from.read_to_end(&mut body)?;
            body
        }
    };
    Ok((status, body))
}
