//! Sends one request to the front.

use crate::Failure;
use crate::http::front::Front;
use crate::http::reply::Reply;
use serde_json::Value;
use std::io::{Read, Write};
use std::net::TcpStream;

impl Front {
    /// One request: `proof` goes in the `jowgik-proof` header, `body` as JSON.
    ///
    /// # Errors
    /// `FrontUnreached` when the connection or the exchange fails; `FrontReplyUnread` for a reply that is no HTTP reply with a JSON body.
    pub fn send(&self, method: &str, path: &str, proof: Option<&Value>, body: Option<&Value>) -> Result<Reply, Failure> {
        let mut stream = TcpStream::connect((self.host.as_str(), self.port)).map_err(|_unreached| Failure::FrontUnreached)?;
        let sent = match body {
            Some(json) => json.to_string(),
            None => String::new(),
        };
        let mut request = format!("{method} {path} HTTP/1.1\r\nhost: front\r\nconnection: close\r\ncontent-type: application/json\r\ncontent-length: {}\r\n", sent.len());
        if let Some(proof) = proof {
            request.push_str(&format!("jowgik-proof: {proof}\r\n"));
        }
        request.push_str("\r\n");
        request.push_str(&sent);
        stream.write_all(request.as_bytes()).map_err(|_unsent| Failure::FrontUnreached)?;
        let mut reply = String::new();
        let _read = stream.read_to_string(&mut reply).map_err(|_unread| Failure::FrontUnreached)?;
        let (head, text) = reply.split_once("\r\n\r\n").ok_or(Failure::FrontReplyUnread)?;
        let status = head.split(' ').nth(1).ok_or(Failure::FrontReplyUnread)?.parse::<u16>().map_err(|_not_a_status| Failure::FrontReplyUnread)?;
        Ok(Reply { status, body: serde_json::from_str(text).map_err(|_not_json| Failure::FrontReplyUnread)? })
    }
}
