//! Sends one request to a server and reads its reply.

use crate::Failure;
use crate::http::address::{Address, Scheme};
use crate::http::reading::{self, Unread};
use crate::http::reply::Reply;
use crate::http::tls;
use crate::http::unanswered::{Broken, How, Illegible, Served, Unreached};
use serde_json::Value;
use serve::listen::Limits;
use std::io::{BufReader, Error, ErrorKind, Read, Write};
use std::net::{TcpStream, ToSocketAddrs};
use zeroize::Zeroizing;

/// One request: its method, its path with its query, the headers it adds and its JSON body.
#[derive(Debug)]
pub struct Asked<'a> {
    pub(crate) method: &'a str,
    pub(crate) path: &'a str,
    pub(crate) headers: &'a [(&'a str, &'a str)],
    pub(crate) body: Option<&'a Value>,
}

/// `request` written whole to `stream` and the reply read from it.
fn spoken<S: Read + Write>(mut stream: S, request: &[u8]) -> Result<(u16, Vec<u8>), Unread> {
    stream.write_all(request)?;
    stream.flush()?;
    reading::reply(&mut BufReader::new(stream))
}

impl Address {
    /// A connection to the server, at the first of its host's addresses that takes one. The limits are the front's own
    /// (`Limits::SERVER`): it reads a request within `read`, so a connection or a write that waits longer is given up, and it holds a
    /// connection that carries nothing for `idle`, so a read that waits longer has no answer to come.
    fn connected(&self) -> Result<TcpStream, Broken> {
        let mut failed = Broken::from(Error::from(ErrorKind::AddrNotAvailable));
        for address in (self.host.as_str(), self.port).to_socket_addrs()? {
            match TcpStream::connect_timeout(&address, Limits::SERVER.read()) {
                Ok(stream) => {
                    stream.set_write_timeout(Some(Limits::SERVER.read()))?;
                    stream.set_read_timeout(Some(Limits::SERVER.idle()))?;
                    return Ok(stream);
                }
                Err(why) => failed = Broken::from(why),
            }
        }
        Err(failed)
    }

    /// The bytes of `asked` as HTTP/1.1, wiped when dropped: its headers may carry the console's session.
    fn written(&self, asked: &Asked<'_>) -> Zeroizing<Vec<u8>> {
        let sent = match asked.body {
            Some(json) => json.to_string(),
            None => String::new(),
        };
        let mut head = format!("{} {} HTTP/1.1\r\nhost: {}\r\nuser-agent: sreg/{}\r\nconnection: close\r\ncontent-type: application/json\r\ncontent-length: {}\r\n", asked.method, asked.path, self.authority(), env!("CARGO_PKG_VERSION"), sent.len());
        for (name, value) in asked.headers {
            for part in [*name, ": ", *value, "\r\n"] {
                head.push_str(part);
            }
        }
        head.push_str("\r\n");
        head.push_str(&sent);
        Zeroizing::new(head.into_bytes())
    }

    /// The request spoken by the address's scheme, and the reply's status and body.
    fn answered(&self, asked: &Asked<'_>) -> Result<(u16, Vec<u8>), Unread> {
        let request = self.written(asked);
        let stream = self.connected().map_err(Unread::Broken)?;
        match self.scheme {
            Scheme::Plain => spoken(stream, &request),
            Scheme::Secured => spoken(tls::secured(&self.host, stream).map_err(Unread::Broken)?, &request),
        }
    }

    /// One request to the server `served` over a connection of its own, closed after its reply.
    ///
    /// # Errors
    /// `FrontUnreached` when the connection, its TLS or the exchange fails, `Silent` when the server kept silent past the limits of
    /// `connected`; `FrontReplyUnread` for a reply that is no HTTP reply with a JSON body.
    pub(crate) fn exchanged(&self, served: Served, asked: &Asked<'_>) -> Result<Reply, Failure> {
        let (status, text) = match self.answered(asked) {
            Ok(answered) => answered,
            Err(Unread::Broken(broken)) => return Err(Failure::FrontUnreached(Unreached { served, broken })),
            Err(Unread::NotHttp) => return Err(Failure::FrontReplyUnread(Illegible { served, how: How::Cut })),
        };
        match serde_json::from_slice(&text) {
            Ok(body) => Ok(Reply { status, body }),
            Err(_not_json) => Err(Failure::FrontReplyUnread(Illegible { served, how: How::NotJson(status) })),
        }
    }
}
