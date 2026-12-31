//! The answer that asks a client to come again.

use base::limits::SERVER_FULL_RETRY;

/// The answer that asks a client to come again: to a connection a cap has no room for, its request unread, and to one whose product did not
/// wake in time.
#[must_use]
pub fn busy() -> String {
    format!("HTTP/1.1 503 Service Unavailable\r\nretry-after: {}\r\ncontent-length: 0\r\nconnection: close\r\n\r\n", SERVER_FULL_RETRY.as_secs())
}
