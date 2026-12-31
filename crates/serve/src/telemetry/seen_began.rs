//! The reading of a request's head, as the front begins to answer it.

use super::client;
use super::seen::Seen;
use base::limits::TELEMETRY_METHOD_CHARACTERS;
use hyper::header::HeaderValue;
use std::time::Instant;

impl Seen {
    /// A request of `method` on `path`, its client named by `client`, begun now, no proof seen yet. The route is the listing's own
    /// name for it (`Route::named_by`), none when no route has this method and path.
    #[must_use]
    pub(crate) fn began(method: &str, path: &str, client: Option<&HeaderValue>) -> Self {
        let route = crate::route::named_route(method, path);
        Self { method: method.chars().take(TELEMETRY_METHOD_CHARACTERS).collect(), route, client: client::of(client), began: Instant::now(), proofs: Vec::new(), named: None }
    }
}
