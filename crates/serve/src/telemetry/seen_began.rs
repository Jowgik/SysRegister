//! The reading of a request's head, as the front begins to answer it.

use super::client::Client;
use super::seen::Seen;
use hyper::header::HeaderValue;
use std::time::Instant;

/// The characters of a method that are kept: a request no route reads may name any method.
const METHOD_LONGEST: usize = 16;

impl Seen {
    /// A request of `method` on `path`, its client named by `client`, begun now, no proof seen yet. The route is the listing's own
    /// name for it (`Route::template`), none when no route has this method and path.
    #[must_use]
    pub(crate) fn began(method: &str, path: &str, client: Option<&HeaderValue>) -> Self {
        let route = match crate::route::Route::of(method, path) {
            Ok(route) => Some(route.template()),
            Err(_unknown) => None,
        };
        Self { method: method.chars().take(METHOD_LONGEST).collect(), route, client: Client::of(client), began: Instant::now(), proofs: Vec::new() }
    }
}
