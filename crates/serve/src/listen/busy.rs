//! The answer that asks a client to come again.

/// The answer that asks a client to come again: to a connection a cap has no room for, its request unread, and to one whose product did not
/// wake in time.
pub const fn busy() -> &'static [u8] {
    b"HTTP/1.1 503 Service Unavailable\r\nretry-after: 1\r\ncontent-length: 0\r\nconnection: close\r\n\r\n"
}
