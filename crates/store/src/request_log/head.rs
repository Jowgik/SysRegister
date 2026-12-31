//! What the front read of a request's head.

use crate::request_log::client::Client;

/// What the front read of a request's head: its method, the route that reads it and the client its `user-agent` header named.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Head {
    method: String,
    route: Option<String>,
    client: Client,
}

impl Head {
    /// The head of a request of `method`, read by `route` (none when no route has its method and path), from `client`.
    #[must_use]
    pub const fn of(method: String, route: Option<String>, client: Client) -> Self {
        Self { method, route, client }
    }

    /// The request's method.
    #[must_use]
    pub fn method(&self) -> &str {
        &self.method
    }

    /// The route that read the request, as the listing names it; none when no route has its method and path.
    #[must_use]
    pub fn route(&self) -> Option<&str> {
        self.route.as_deref()
    }

    /// The client the request's `user-agent` header named.
    #[must_use]
    pub const fn client(&self) -> &Client {
        &self.client
    }
}
