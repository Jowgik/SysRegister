//! The one blocking HTTP/1.1 request the commands that drive a server make: a request over its own connection, over TLS to any machine
//! but this one, closed after its reply, its body as JSON. The commands that make bytes only touch no network.
//!
//! `Address` is where a server is; `Front` is a front at one, and names every route of it; the console's routes are `crate::console`'s.

pub mod address;
pub mod front;
pub mod reading;
pub mod reply;
pub mod sending;
mod tls;
pub mod unanswered;
pub mod under;

pub use address::Address;
pub use front::Front;
pub use reply::Reply;
pub(crate) use sending::Asked;
pub use under::Under;
