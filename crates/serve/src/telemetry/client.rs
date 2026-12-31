//! The client a request names: the request log's own type (`store::request_log::Client`), which the front reads here from a request's
//! `user-agent` header and the log keeps, so it has one home.

use base::limits::TELEMETRY_CLIENT_CHARACTERS;
use hyper::header::HeaderValue;

pub use store::request_log::Client;

/// The client of a request's `user-agent` header.
#[must_use]
pub fn of(header: Option<&HeaderValue>) -> Client {
    match header {
        None => Client::Unnamed,
        Some(value) => match value.to_str() {
            Ok(text) => Client::Named(text.chars().take(TELEMETRY_CLIENT_CHARACTERS).collect()),
            Err(_not_text) => Client::NotText,
        },
    }
}
