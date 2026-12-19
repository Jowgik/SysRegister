//! A connection as a listener gives it.

use super::place::Place;
use tokio::net::TcpStream;

/// A connection as a listener gives it.
#[derive(Debug)]
pub enum Arrived {
    /// It has its place in every count.
    Admitted(TcpStream, Place),
    /// A count has no room for it: it is answered 503 (`turned_away`) and its request is not read.
    Full(TcpStream),
}
