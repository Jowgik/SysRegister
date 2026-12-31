//! The pools of connections to a database.

use base::limits::DATABASE_CONNECTION_WAIT;
use sqlx::postgres::PgPoolOptions;

/// The options of every pool the engine and its programs open: at most `connections` connections, each ask for one bounded by
/// `DATABASE_CONNECTION_WAIT`. Within it the library tries a connection again only when the server refused the socket, answered that it
/// starts up, or answered that it holds as many connections as it takes; any other refusal is given at once. An ask that meets the bound
/// is refused `PoolTimedOut`.
#[must_use]
pub fn options(connections: u32) -> PgPoolOptions {
    PgPoolOptions::new().max_connections(connections).acquire_timeout(DATABASE_CONNECTION_WAIT)
}
